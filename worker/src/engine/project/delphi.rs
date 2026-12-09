use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::{Duration, Instant, SystemTime};

use super::{
    Built, Clock, Kind, Module, SourceState, delphi_plan, failure_warning, prune_imported_consts,
    stem, used_externs,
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
    let globals = program
        .globals
        .iter()
        .map(|id| program.var(*id))
        .filter(|var| var.kind == VarKind::Global && var.line != 0)
        .map(|var| var.display.clone())
        .collect();
    UnitExport {
        module: module.to_string(),
        routines,
        consts,
        globals,
    }
}

struct Parsed {
    source: usize,
    id: String,
    ast: ast::Program,
}

fn lower_alone(
    index: usize,
    parsed: &[Parsed],
    sources: &mut [SourceState],
    env: &mut Env,
    budget: &Budget,
    clock: &mut Clock,
    entry: Option<usize>,
) -> Result<Option<Module>, EngineError> {
    budget.check()?;
    let item = &parsed[index];
    let result = clock.run(Phase::Transform, || {
        match lower_with(&item.ast, Some(&item.id), budget, env) {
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
            return Ok(None);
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
    Ok(Some(Module {
        key: item.id.clone(),
        path: state.path.clone(),
        program,
        called: false,
        entry: Some(index) == entry,
    }))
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
            modules: Vec::new(),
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
    let asts: Vec<&ast::Program> = parsed.iter().map(|item| &item.ast).collect();
    let facts = delphi_plan::facts(&asts, &units);
    let mut edges = BTreeSet::new();
    for (index, item) in parsed.iter().enumerate() {
        for dep in facts[index]
            .interface_uses
            .iter()
            .chain(&facts[index].implementation_uses)
        {
            edges.insert(GraphEdge {
                from: item.id.clone(),
                to: parsed[*dep].id.clone(),
                kind: "uses".into(),
            });
        }
    }
    let plan = delphi_plan::plan(&facts);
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
    let mut lowered: Vec<(usize, Module, Vec<usize>)> = Vec::new();
    for &index in &plan.singles {
        if let Some(module) =
            lower_alone(index, &parsed, &mut sources, &mut env, budget, clock, entry)?
        {
            lowered.push((index, module, vec![index]));
        }
    }
    let mut keys: HashSet<String> = lowered
        .iter()
        .map(|(_, module, _)| module.key.to_ascii_lowercase())
        .collect();
    for group in &plan.groups {
        let asts: Vec<_> = group.members.iter().map(|&i| &parsed[i].ast).collect();
        let (mut program, trackers) = match clock.run(Phase::Transform, || {
            lower_linked(
                &asts,
                &group.initialization,
                &parsed[group.root].ast,
                budget,
                &env,
            )
        }) {
            Ok(result) => result,
            Err(EngineError::Timeout) => return Err(EngineError::Timeout),
            Err(_) => {
                for &index in &group.members {
                    if plan.singles.contains(&index) {
                        continue;
                    }
                    if let Some(module) =
                        lower_alone(index, &parsed, &mut sources, &mut env, budget, clock, entry)?
                    {
                        keys.insert(module.key.to_ascii_lowercase());
                        lowered.push((index, module, vec![index]));
                    }
                }
                continue;
            }
        };
        transform::run(&mut program);
        for (&index, tracker) in group.members.iter().zip(trackers) {
            let state = &mut sources[parsed[index].source];
            state.tracker.get_or_insert(tracker);
        }
        let root = &parsed[group.root];
        let mut key = root.id.clone();
        while !keys.insert(key.to_ascii_lowercase()) {
            key.push('_');
        }
        lowered.push((
            group.root,
            Module {
                key,
                path: sources[root.source].path.clone(),
                program,
                called: false,
                entry: Some(group.root) == entry,
            },
            group.members.clone(),
        ));
    }
    lowered.sort_by_key(|(root, _, _)| *root);
    let mut modules = Vec::new();
    for (_, module, members) in lowered {
        for index in members {
            sources[parsed[index].source].modules.push(modules.len());
        }
        modules.push(module);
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
