use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::replacing;
use super::{
    Built, Clock, Kind, MAX_COPY_DEPTH, Module, RecordType, SourceState, failure_warning, stem,
    topo_order, used_externs,
};
use crate::engine::cobol::ast::{self, StmtKind};
use crate::engine::cobol::lexer::{Kind as Tok, Token, lex};
use crate::engine::cobol::lower::{Callee, Env, dynamic, lower_with};
use crate::engine::cobol::parser::parse;
use crate::engine::ir::Program;
use crate::engine::{Budget, EngineError, Phase, transform};
use crate::model::{DisplayMode, GraphEdge, ProjectFile, SourceLanguage};

const MAX_EXPANDED_TOKENS: usize = 400_000;
const MAX_COPY_EXPANSIONS: usize = 5_000;
const MAX_COPY_ISSUES: usize = 50;

#[derive(Default)]
struct Expansion {
    tokens: Vec<Token>,
    copies: Vec<(String, usize)>,
    missing: Vec<(String, usize, String)>,
    issues: Vec<(usize, String)>,
    books: BTreeSet<usize>,
    expansions: usize,
    missing_names: HashSet<String>,
    dropped: usize,
}

impl Expansion {
    fn issue(&mut self, line: usize, message: String) {
        if self.issues.len() < MAX_COPY_ISSUES {
            self.issues.push((line, message));
        } else {
            self.dropped += 1;
        }
    }

    fn missing(&mut self, name: String, line: usize, text: String) {
        if self.missing_names.insert(name.clone()) {
            if self.missing.len() < MAX_COPY_ISSUES {
                self.missing.push((name, line, text));
            } else {
                self.dropped += 1;
            }
        }
    }

    fn finish(mut self) -> Self {
        if self.dropped > 0 {
            let line = self.issues.last().map(|issue| issue.0).unwrap_or(1);
            self.issues.push((
                line,
                format!("{} avisos más de COPY no se muestran", self.dropped),
            ));
        }
        self
    }
}

fn copy_name(token: &Token) -> Option<String> {
    let raw = match token.kind {
        Tok::Word | Tok::Str => token.text.trim().to_string(),
        _ => return None,
    };
    let base = raw.rsplit(['/', '\\']).next().unwrap_or(&raw).to_string();
    let name = match base.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => base,
    };
    (!name.is_empty()).then(|| name.to_ascii_uppercase())
}

#[allow(clippy::too_many_arguments)]
fn expand(
    tokens: &[Token],
    index: &HashMap<String, usize>,
    books: &[Option<Vec<Token>>],
    stack: &mut Vec<usize>,
    line: Option<usize>,
    out: &mut Expansion,
    budget: &Budget,
) -> Result<(), EngineError> {
    let mut position = 0;
    while position < tokens.len() {
        budget.tick()?;
        let token = &tokens[position];
        let name = tokens.get(position + 1).and_then(copy_name);
        if !(token.is_word("COPY") && name.is_some()) {
            let mut token = token.clone();
            if let Some(line) = line {
                token.line = line;
            }
            out.tokens.push(token);
            budget.spend_tokens(1)?;
            if out.tokens.len() > MAX_EXPANDED_TOKENS {
                return Err(EngineError::Limit(format!(
                    "El programa expande más de {MAX_EXPANDED_TOKENS} tokens de COBOL (contando cada COPY)"
                )));
            }
            position += 1;
            continue;
        }
        let name = name.unwrap_or_default();
        let copy_line = line.unwrap_or(token.line);
        out.expansions += 1;
        let end = replacing::statement_end(tokens, position + 2);
        let clause = tokens[position + 2..end]
            .iter()
            .position(|token| token.is_word("REPLACING"))
            .map(|at| &tokens[position + 3 + at..end]);
        let text: String = tokens[position..end.min(tokens.len())]
            .iter()
            .map(|token| token.raw.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        position = end + 1;
        if out.expansions > MAX_COPY_EXPANSIONS {
            if out.expansions == MAX_COPY_EXPANSIONS + 1 {
                out.issue(
                    copy_line,
                    format!("el programa supera {MAX_COPY_EXPANSIONS} sentencias COPY; las siguientes no se incluyeron"),
                );
            }
            continue;
        }
        match index.get(&name) {
            Some(book) if stack.contains(book) || stack.len() >= MAX_COPY_DEPTH => {
                out.issue(
                    copy_line,
                    format!("COPY {name} es recursivo o supera {MAX_COPY_DEPTH} niveles de anidamiento; no se incluyó"),
                );
            }
            Some(book) => {
                let Some(content) = &books[*book] else {
                    out.missing(name.clone(), copy_line, text);
                    continue;
                };
                let replaced = match clause.map(replacing::parse) {
                    Some(Ok(rules)) => Some(replacing::apply(
                        content,
                        &rules,
                        budget,
                        MAX_EXPANDED_TOKENS,
                    )?),
                    Some(Err(reason)) => {
                        out.issue(
                            copy_line,
                            format!("COPY {name} REPLACING no se aplicó ({reason}); se incluyó el copybook tal cual"),
                        );
                        None
                    }
                    None => None,
                };
                if line.is_none() {
                    out.copies.push((name.clone(), copy_line));
                }
                out.books.insert(*book);
                stack.push(*book);
                expand(
                    replaced.as_deref().unwrap_or(content),
                    index,
                    books,
                    stack,
                    Some(copy_line),
                    out,
                    budget,
                )?;
                stack.pop();
            }
            None => out.missing(name.clone(), copy_line, text),
        }
    }
    Ok(())
}

fn program_id(tokens: &[Token]) -> Option<String> {
    let at = tokens
        .iter()
        .position(|token| token.is_word("PROGRAM-ID"))?;
    tokens[at + 1..]
        .iter()
        .find(|token| token.kind != Tok::Period)
        .filter(|token| matches!(token.kind, Tok::Word | Tok::Str))
        .map(|token| token.text.trim().to_ascii_uppercase())
}

fn is_program(path: &str, tokens: &[Token]) -> bool {
    if super::extension(path) == "cpy" {
        return false;
    }
    tokens.iter().enumerate().any(|(index, token)| {
        token.is_word("PROGRAM-ID")
            || ((token.is_word("IDENTIFICATION")
                || token.is_word("ID")
                || token.is_word("PROCEDURE"))
                && tokens
                    .get(index + 1)
                    .is_some_and(|next| next.is_word("DIVISION")))
    })
}

fn group_names(ast: &ast::Program) -> Vec<String> {
    let mut out = Vec::new();
    for (position, item) in ast.items.iter().enumerate() {
        if item.level != 1 {
            continue;
        }
        let Some(name) = &item.name else {
            continue;
        };
        let next = ast.items[position + 1..]
            .iter()
            .find(|next| next.level != 88)
            .map(|next| next.level);
        if next.is_some_and(|level| (2..=49).contains(&level)) {
            out.push(name.clone());
        }
    }
    out
}

fn calls(stmts: &[ast::Stmt], out: &mut BTreeSet<String>) {
    for stmt in stmts {
        if let StmtKind::Call(call) = &stmt.kind
            && let Some(program) = &call.program
        {
            out.insert(program.clone());
        }
        for nested in stmt.nested() {
            calls(nested, out);
        }
    }
}

struct Parsed {
    source: usize,
    id: String,
    ast: ast::Program,
    expansion: Expansion,
    called: BTreeSet<String>,
}

pub(crate) fn build(
    files: &[&ProjectFile],
    budget: &Budget,
    clock: &mut Clock,
    workers: usize,
    display: DisplayMode,
) -> Result<Built, EngineError> {
    let mut sources = Vec::new();
    let mut lexed: Vec<Option<Vec<Token>>> = Vec::new();
    let all_tokens = clock.run(Phase::Lex, || {
        super::parallel::map(files, workers, |file| {
            match super::sized(&file.content).and_then(|()| lex(&file.content, budget)) {
                Ok(tokens) => Ok(Ok(tokens)),
                Err(EngineError::Timeout) => Err(EngineError::Timeout),
                Err(error) => Ok(Err(error)),
            }
        })
    })?;
    for (file, tokens) in files.iter().zip(all_tokens) {
        let lines = file.content.lines().count() as u64;
        let mut state = SourceState {
            path: file.path.clone(),
            id: stem(&file.path).to_ascii_uppercase(),
            kind: Kind::Copybook,
            lines,
            tracker: None,
            modules: Vec::new(),
            book: None,
            extra: Vec::new(),
            failed: false,
        };
        match tokens {
            Ok(tokens) => {
                if is_program(&file.path, &tokens) {
                    state.kind = Kind::Program;
                    if let Some(id) = program_id(&tokens) {
                        state.id = id;
                    }
                }
                lexed.push(Some(tokens));
            }
            Err(error) => {
                state.kind = if super::extension(&file.path) == "cpy" {
                    Kind::Copybook
                } else {
                    Kind::Program
                };
                state
                    .extra
                    .push(failure_warning(SourceLanguage::Cobol, &error));
                state.failed = true;
                lexed.push(None);
            }
        }
        sources.push(state);
    }
    let mut book_index: HashMap<String, usize> = HashMap::new();
    let mut books: Vec<Option<Vec<Token>>> = Vec::new();
    let mut book_sources: Vec<usize> = Vec::new();
    for (position, state) in sources.iter().enumerate() {
        if state.kind != Kind::Copybook {
            continue;
        }
        let name = state.id.clone();
        if book_index.contains_key(&name) {
            continue;
        }
        book_index.insert(name, books.len());
        books.push(lexed[position].clone());
        book_sources.push(position);
    }
    let mut edges = BTreeSet::new();
    let mut copybook_groups: HashSet<String> = HashSet::new();
    let mut group_book: BTreeMap<String, usize> = BTreeMap::new();
    let mut record_programs: Vec<Program> = Vec::new();
    let mut records: Vec<RecordType> = Vec::new();
    let mut book_asts: Vec<Option<ast::Program>> = Vec::new();
    for (book, source) in book_sources.iter().enumerate() {
        let Some(tokens) = &books[book] else {
            book_asts.push(None);
            continue;
        };
        let mut expansion = Expansion::default();
        let mut stack = vec![book];
        expand(
            tokens,
            &book_index,
            &books,
            &mut stack,
            None,
            &mut expansion,
            budget,
        )?;
        for nested in &expansion.books {
            let from = sources[*source].id.clone();
            let to = sources[book_sources[*nested]].id.clone();
            edges.insert(GraphEdge {
                from,
                to,
                kind: "copy".into(),
            });
        }
        let parsed = clock.run(Phase::Parse, || match parse(&expansion.tokens, budget) {
            Ok(ast) => Ok(Some(ast)),
            Err(EngineError::Timeout) => Err(EngineError::Timeout),
            Err(_) => Ok(None),
        })?;
        if let Some(ast) = &parsed {
            for name in group_names(ast) {
                if copybook_groups.insert(name.clone()) {
                    group_book.insert(name, book);
                }
            }
        }
        book_asts.push(parsed);
    }
    for (book, parsed) in book_asts.iter().enumerate() {
        let Some(ast) = parsed else {
            continue;
        };
        let env = Env {
            project: true,
            copybook_groups: copybook_groups.clone(),
            ..Env::default()
        };
        let source = book_sources[book];
        let name = sources[source].id.clone();
        let lowered = clock.run(Phase::Transform, || {
            match lower_with(ast, Some(&name), budget, &env) {
                Ok(result) => Ok(Some(result)),
                Err(EngineError::Timeout) => Err(EngineError::Timeout),
                Err(_) => Ok(None),
            }
        })?;
        let Some((program, tracker)) = lowered else {
            continue;
        };
        let owner = record_programs.len();
        let mut any = false;
        for holder in &program.link.holders {
            if group_book.get(&holder.key) == Some(&book) {
                records.push(RecordType {
                    key: holder.key.clone(),
                    book: name.clone(),
                    owner,
                    fields: holder.fields.clone(),
                });
                any = true;
            }
        }
        sources[source].tracker = Some(tracker);
        sources[source].book = Some(name.clone());
        if any {
            record_programs.push(program);
        }
    }
    let candidates: Vec<usize> = sources
        .iter()
        .enumerate()
        .filter(|(position, state)| {
            state.kind == Kind::Program && !state.failed && lexed[*position].is_some()
        })
        .map(|(position, _)| position)
        .collect();
    let expanded = clock.run(Phase::Parse, || {
        super::parallel::map(&candidates, workers, |position| {
            let Some(tokens) = &lexed[*position] else {
                return Ok(None);
            };
            let mut expansion = Expansion::default();
            let mut stack = Vec::new();
            expand(
                tokens,
                &book_index,
                &books,
                &mut stack,
                None,
                &mut expansion,
                budget,
            )?;
            let mut expansion = expansion.finish();
            let ast = match parse(&expansion.tokens, budget) {
                Ok(ast) => Ok(ast),
                Err(EngineError::Timeout) => return Err(EngineError::Timeout),
                Err(error) => Err(error),
            };
            expansion.tokens = Vec::new();
            Ok(Some((ast, expansion)))
        })
    })?;
    let mut parsed: Vec<Parsed> = Vec::new();
    for (position, outcome) in candidates.into_iter().zip(expanded) {
        let Some((ast, expansion)) = outcome else {
            continue;
        };
        let state = &mut sources[position];
        let ast = match ast {
            Ok(ast) => ast,
            Err(error) => {
                state
                    .extra
                    .push(failure_warning(SourceLanguage::Cobol, &error));
                state.failed = true;
                continue;
            }
        };
        let mut called = BTreeSet::new();
        calls(&ast.leading, &mut called);
        for unit in &ast.units {
            calls(&unit.body, &mut called);
        }
        for values in dynamic::targets(&ast).into_values().flatten() {
            called.extend(values);
        }
        parsed.push(Parsed {
            source: position,
            id: state.id.clone(),
            ast,
            expansion,
            called,
        });
    }
    let mut seen_ids = BTreeSet::new();
    parsed.retain(|item| seen_ids.insert(item.id.clone()));
    let by_id: HashMap<String, usize> = parsed
        .iter()
        .enumerate()
        .map(|(index, item)| (item.id.clone(), index))
        .collect();
    let deps: Vec<BTreeSet<usize>> = parsed
        .iter()
        .map(|item| {
            item.called
                .iter()
                .filter_map(|id| by_id.get(id).copied())
                .collect()
        })
        .collect();
    let mut book_uses: BTreeMap<String, u64> = BTreeMap::new();
    for item in &parsed {
        let from = item.id.clone();
        for book in &item.expansion.books {
            let to = sources[book_sources[*book]].id.clone();
            edges.insert(GraphEdge {
                from: from.clone(),
                to,
                kind: "copy".into(),
            });
        }
        for (name, _) in &item.expansion.copies {
            *book_uses.entry(name.clone()).or_insert(0) += 1;
        }
        for target in &item.called {
            if by_id.contains_key(target) {
                edges.insert(GraphEdge {
                    from: from.clone(),
                    to: target.clone(),
                    kind: "call".into(),
                });
            }
        }
    }
    let order = topo_order(parsed.len(), &deps);
    let called_by_someone: BTreeSet<usize> = deps.iter().flatten().copied().collect();
    let roots: Vec<usize> = (0..parsed.len())
        .filter(|index| !called_by_someone.contains(index))
        .collect();
    let entry = roots
        .iter()
        .copied()
        .max_by(|a, b| {
            deps[*a]
                .len()
                .cmp(&deps[*b].len())
                .then_with(|| parsed[*b].id.cmp(&parsed[*a].id))
        })
        .or_else(|| (!parsed.is_empty()).then_some(0));
    let mut signatures: HashMap<String, Option<Vec<Option<String>>>> = HashMap::new();
    let mut lowered: Vec<Option<Module>> = (0..parsed.len()).map(|_| None).collect();
    for index in order {
        budget.check()?;
        let item = &parsed[index];
        let mut callees = HashMap::new();
        for other in &parsed {
            callees.insert(
                other.id.clone(),
                Callee {
                    module: other.id.clone(),
                    params: signatures.get(&other.id).cloned().flatten(),
                },
            );
        }
        let env = Env {
            project: true,
            display,
            copybook_groups: copybook_groups.clone(),
            callees,
            copies: item.expansion.copies.clone(),
            missing_copies: item.expansion.missing.clone(),
            copy_issues: item.expansion.issues.clone(),
        };
        let result = clock.run(Phase::Transform, || {
            match lower_with(&item.ast, Some(&item.id), budget, &env) {
                Ok(result) => Ok(Ok(result)),
                Err(EngineError::Timeout) => Err(EngineError::Timeout),
                Err(error) => Ok(Err(error)),
            }
        })?;
        let state = &mut sources[item.source];
        let (mut program, tracker) = match result {
            Ok(result) => result,
            Err(error) => {
                state
                    .extra
                    .push(failure_warning(SourceLanguage::Cobol, &error));
                state.failed = true;
                signatures.insert(item.id.clone(), None);
                continue;
            }
        };
        transform::run(&mut program);
        let used = used_externs(&program);
        program.link.externs.retain(|id, _| used.contains(id));
        let params: Vec<Option<String>> = program
            .link
            .entry_params
            .iter()
            .map(|param| {
                program
                    .link
                    .holder(param.holder)
                    .map(|holder| holder.key.clone())
            })
            .collect();
        signatures.insert(item.id.clone(), Some(params));
        state.tracker = Some(tracker);
        let is_entry = Some(index) == entry;
        lowered[index] = Some(Module {
            key: item.id.clone(),
            path: state.path.clone(),
            program,
            called: !is_entry,
            entry: is_entry,
        });
    }
    let mut modules = Vec::new();
    for (index, module) in lowered.into_iter().enumerate() {
        if let Some(module) = module {
            sources[parsed[index].source].modules.push(modules.len());
            modules.push(module);
        }
    }
    if !modules.iter().any(|module| module.entry)
        && let Some(first) = modules.first_mut()
    {
        first.entry = true;
        first.called = false;
    }
    for module in &mut modules {
        if module.entry {
            for holder in &mut module.program.link.holders {
                holder.linkage = false;
            }
            module.program.link.entry_params.clear();
        }
    }
    for (index, module) in modules.iter().enumerate() {
        for holder in &module.program.link.holders {
            if records.iter().any(|record| record.key == holder.key) {
                continue;
            }
            let owner = record_programs.len();
            record_programs.push(module.program.clone());
            records.push(RecordType {
                key: holder.key.clone(),
                book: holder.key.clone(),
                owner,
                fields: holder.fields.clone(),
            });
            let _ = index;
        }
    }
    Ok(Built {
        modules,
        record_programs,
        records,
        sources,
        edges,
        book_uses,
    })
}
