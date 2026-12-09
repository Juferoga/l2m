use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::{Duration, Instant, SystemTime};

use super::{
    Built, Clock, Kind, Module, SourceState, failure_warning, prune_imported_consts, stem,
    topo_order, used_externs,
};
use crate::engine::delphi::ast;
use crate::engine::delphi::lexer::lex_full;
use crate::engine::delphi::lower::{Env, ExportedRoutine, UnitExport, lower_linked, lower_with};
use crate::engine::delphi::parser::parse_mode;
use crate::engine::ir::{Program, RoutineId, Type, VarKind};
use crate::engine::{Budget, EngineError, Phase, transform};
use crate::model::{DisplayMode, GraphEdge, ProjectFile, SourceLanguage};

pub const STANDARD_UNITS: &[&str] = &[
    "System",
    "SysUtils",
    "Classes",
    "Math",
    "StrUtils",
    "DateUtils",
    "Types",
    "Variants",
    "Windows",
    "Messages",
    "Character",
    "Contnrs",
    "IOUtils",
    "Generics",
    "Forms",
    "Controls",
    "Graphics",
    "Dialogs",
    "StdCtrls",
    "ExtCtrls",
    "ComCtrls",
    "DB",
    "Data",
    "Vcl",
    "FMX",
    "Winapi",
    "Crt",
    "Dos",
    "ObjPas",
    "FGL",
    "BaseUnix",
    "Unix",
    "UnixType",
    "CTypes",
    "DynLibs",
    "SyncObjs",
    "TypInfo",
    "Rtti",
];

fn export(program: &Program, module: &str) -> UnitExport {
    let mut routines = Vec::new();
    for (position, routine) in program.routines.iter().enumerate() {
        if !routine.public || program.link.is_extern(RoutineId(position)) {
            continue;
        }
        let shares_objects = routine.returns.as_ref().is_some_and(Type::has_object)
            || routine
                .params
                .iter()
                .any(|id| program.var(*id).ty.has_object());
        if shares_objects {
            continue;
        }
        routines.push(ExportedRoutine {
            name: routine.display.clone(),
            params: routine
                .params
                .iter()
                .map(|id| {
                    let var = program.var(*id);
                    (var.display.clone(), var.ty.clone())
                })
                .collect(),
            returns: routine.returns.clone(),
        });
    }
    let mut consts = Vec::new();
    for id in &program.globals {
        let var = program.var(*id);
        if var.kind == VarKind::Const
            && var.line != 0
            && let Some(init) = &var.init
            && init.is_literal()
        {
            consts.push((var.display.clone(), var.ty.clone(), init.clone()));
        }
    }
    UnitExport {
        module: module.to_string(),
        routines,
        consts,
    }
}

struct Parsed {
    source: usize,
    id: String,
    ast: ast::Program,
}

fn linked_groups(parsed: &[Parsed], deps: &[BTreeSet<usize>], order: &[usize]) -> Vec<Vec<usize>> {
    let mut neighbors = deps.to_vec();
    for (source, imports) in deps.iter().enumerate() {
        for &target in imports {
            neighbors[target].insert(source);
        }
    }
    let mut seen = vec![false; parsed.len()];
    let mut groups = Vec::new();
    for &start in order {
        if seen[start] {
            continue;
        }
        let mut members = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut seen[index], true) {
                continue;
            }
            members.insert(index);
            pending.extend(neighbors[index].iter().copied());
        }
        if members.len() > 1
            && members.iter().filter(|&&i| !parsed[i].ast.unit).count() <= 1
            && members.iter().any(|&i| {
                !parsed[i].ast.public_types.is_empty()
                    || (!deps[i].is_empty()
                        && parsed[i]
                            .ast
                            .routines
                            .iter()
                            .any(|routine| routine.owner.is_some()))
            })
        {
            groups.push(
                order
                    .iter()
                    .filter(|i| members.contains(i))
                    .copied()
                    .collect(),
            );
        }
    }
    groups
}

pub(crate) fn build(
    files: &[&ProjectFile],
    budget: &Budget,
    clock: &mut Clock,
    workers: usize,
    display: DisplayMode,
) -> Result<Built, EngineError> {
    let mut sources = Vec::new();
    let mut parsed: Vec<Parsed> = Vec::new();
    let started = SystemTime::now();
    let analyzed = super::parallel::map(files, workers, |file| {
        if super::extension(&file.path) == "inc" {
            return Ok((None, Duration::ZERO, Duration::ZERO));
        }
        let lexing = Instant::now();
        let lexed = super::sized(&file.content).and_then(|()| lex_full(&file.content, budget));
        let lexed_in = lexing.elapsed();
        let lexed = match lexed {
            Ok(lexed) => lexed,
            Err(EngineError::Timeout) => return Err(EngineError::Timeout),
            Err(error) => return Ok((Some(Err(error)), lexed_in, Duration::ZERO)),
        };
        let parsing = Instant::now();
        match parse_mode(&lexed.tokens, lexed.mode, budget) {
            Ok(ast) => Ok((Some(Ok(ast)), lexed_in, parsing.elapsed())),
            Err(EngineError::Timeout) => Err(EngineError::Timeout),
            Err(error) => Ok((Some(Err(error)), lexed_in, parsing.elapsed())),
        }
    })?;
    let mut analyses = Vec::with_capacity(analyzed.len());
    for (analysis, lexed, parsed_in) in analyzed {
        if analysis.is_some() {
            clock.add(Phase::Lex, started, lexed);
            if !parsed_in.is_zero() {
                clock.add(Phase::Parse, started, parsed_in);
            }
        }
        analyses.push(analysis);
    }
    for (file, analysis) in files.iter().zip(analyses) {
        let lines = file.content.lines().count() as u64;
        let mut state = SourceState {
            path: file.path.clone(),
            id: stem(&file.path),
            kind: Kind::Program,
            lines,
            tracker: None,
            module: None,
            book: None,
            extra: Vec::new(),
            failed: false,
        };
        let Some(ast) = analysis else {
            state.extra.push(crate::model::Warning {
                line: 1,
                code: "DELPHI-UNKNOWN".into(),
                severity: crate::model::Severity::Info,
                message: "Archivo de inclusión ({$I}): no se traduce por separado".into(),
            });
            state.failed = true;
            sources.push(state);
            continue;
        };
        match ast {
            Ok(ast) => {
                if ast.unit {
                    state.kind = Kind::Unit;
                }
                if let Some(name) = &ast.name {
                    state.id = name.clone();
                }
                parsed.push(Parsed {
                    source: sources.len(),
                    id: state.id.clone(),
                    ast,
                });
            }
            Err(error) => {
                state
                    .extra
                    .push(failure_warning(SourceLanguage::Delphi, &error));
                state.failed = true;
            }
        }
        sources.push(state);
    }
    let mut seen = BTreeSet::new();
    parsed.retain(|item| seen.insert(item.id.to_ascii_lowercase()));
    let units: HashMap<String, usize> = parsed
        .iter()
        .enumerate()
        .filter(|(_, item)| item.ast.unit)
        .map(|(index, item)| (item.id.to_ascii_lowercase(), index))
        .collect();
    let mut edges = BTreeSet::new();
    let deps: Vec<BTreeSet<usize>> = parsed
        .iter()
        .map(|item| {
            item.ast
                .uses
                .iter()
                .filter_map(|(name, _)| units.get(&name.to_ascii_lowercase()).copied())
                .collect()
        })
        .collect();
    for (index, item) in parsed.iter().enumerate() {
        for dep in &deps[index] {
            edges.insert(GraphEdge {
                from: item.id.clone(),
                to: parsed[*dep].id.clone(),
                kind: "uses".into(),
            });
        }
    }
    let order = topo_order(parsed.len(), &deps);
    let entry = parsed
        .iter()
        .enumerate()
        .filter(|(_, item)| !item.ast.unit)
        .min_by_key(|(_, item)| (item.ast.name.is_none(), item.id.to_ascii_lowercase()))
        .map(|(index, _)| index);
    let mut env = Env {
        project: true,
        display,
        standard: STANDARD_UNITS.iter().map(|s| s.to_string()).collect(),
        ..Env::default()
    };
    let mut lowered: Vec<Option<Module>> = (0..parsed.len()).map(|_| None).collect();
    let mut owners: Vec<usize> = (0..parsed.len()).collect();
    let mut linked = BTreeSet::new();
    for group in linked_groups(&parsed, &deps, &order) {
        let root = group
            .iter()
            .copied()
            .find(|&i| !parsed[i].ast.unit)
            .unwrap_or(*group.last().expect("linked units"));
        let asts: Vec<_> = group.iter().map(|&i| &parsed[i].ast).collect();
        let (mut program, trackers) = match clock.run(Phase::Transform, || {
            lower_linked(&asts, &parsed[root].ast, budget, &env)
        }) {
            Ok(result) => result,
            Err(EngineError::Timeout) => return Err(EngineError::Timeout),
            Err(_) => continue,
        };
        transform::run(&mut program);
        for (&index, tracker) in group.iter().zip(trackers) {
            sources[parsed[index].source].tracker = Some(tracker);
            owners[index] = root;
            linked.insert(index);
        }
        lowered[root] = Some(Module {
            key: parsed[root].id.clone(),
            path: sources[parsed[root].source].path.clone(),
            program,
            called: false,
            entry: Some(root) == entry,
        });
    }
    for index in order.into_iter().filter(|i| !linked.contains(i)) {
        budget.check()?;
        let item = &parsed[index];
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
                    .push(failure_warning(SourceLanguage::Delphi, &error));
                state.failed = true;
                continue;
            }
        };
        transform::run(&mut program);
        let used = used_externs(&program);
        program.link.externs.retain(|id, _| used.contains(id));
        prune_imported_consts(&mut program);
        if item.ast.unit {
            env.units
                .insert(item.id.to_ascii_lowercase(), export(&program, &item.id));
        }
        state.tracker = Some(tracker);
        let is_entry = Some(index) == entry;
        lowered[index] = Some(Module {
            key: item.id.clone(),
            path: state.path.clone(),
            program,
            called: false,
            entry: is_entry,
        });
    }
    let mut modules = Vec::new();
    for (index, module) in lowered.into_iter().enumerate() {
        if let Some(module) = module {
            for (source, _) in owners
                .iter()
                .enumerate()
                .filter(|(_, owner)| **owner == index)
            {
                sources[parsed[source].source].module = Some(modules.len());
            }
            modules.push(module);
        }
    }
    Ok(Built {
        modules,
        record_programs: Vec::new(),
        records: Vec::new(),
        sources,
        edges,
        book_uses: BTreeMap::new(),
    })
}
