mod cobol;
mod delphi;
mod delphi_plan;
mod layout;
mod parallel;
mod replacing;

pub use parallel::{
    DEFAULT_FILE_CONCURRENCY, MAX_FILE_CONCURRENCY, file_concurrency, set_file_concurrency,
};

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant, SystemTime};

use super::ir::{Expr, Program, RoutineId, Stmt, VarKind, count_var_uses, walk_stmts};
use super::rules::Tracker;
use super::{Budget, EngineError, Phase, PhaseRecord, STACK_SIZE, report};
use crate::model::{
    DisplayMode, ENGINE_VERSION, FileReport, Graph, GraphEdge, GraphNode, ProjectFile,
    ProjectMetrics, ProjectReport, ProjectResult, ProjectWarning, RuleUsage, SourceLanguage,
    TargetLanguage, Warning,
};

pub const MAX_FILES: usize = 200;
pub const MAX_TOTAL_BYTES: usize = 20 * 1024 * 1024;
pub const MAX_COPY_DEPTH: usize = 8;
pub const MAX_PATH_DEPTH: usize = 8;
pub const TIMEOUT: Duration = Duration::from_secs(30);

pub const COBOL_EXTENSIONS: &[&str] = &["cbl", "cob", "cpy", "cobol"];
pub const DELPHI_EXTENSIONS: &[&str] = &["pas", "dpr", "pp", "lpr", "inc"];

#[derive(Debug, Clone)]
pub struct ProjectRequest {
    pub source: SourceLanguage,
    pub target: TargetLanguage,
    pub name: String,
    pub files: Vec<ProjectFile>,
    pub ignored: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectOptions {
    pub display: DisplayMode,
}

#[derive(Debug, Clone)]
pub struct ProjectTranslation {
    pub result: ProjectResult,
    pub metrics: ProjectMetrics,
    pub phases: Vec<PhaseRecord>,
}

pub fn accepts(source: SourceLanguage, path: &str) -> bool {
    let extension = extension(path);
    let list = match source {
        SourceLanguage::Cobol => COBOL_EXTENSIONS,
        SourceLanguage::Delphi => DELPHI_EXTENSIONS,
    };
    list.contains(&extension.as_str())
}

pub(crate) fn extension(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext.to_ascii_lowercase(),
        _ => String::new(),
    }
}

pub(crate) fn stem(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => base.to_string(),
    }
}

pub fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && !path.contains(':')
        && path.split('/').count() <= MAX_PATH_DEPTH
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

pub fn sanitize_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        .take(60)
        .collect();
    let cleaned = cleaned
        .trim_matches(|ch| ch == '.' || ch == '-')
        .to_string();
    if cleaned.is_empty() {
        "proyecto".to_string()
    } else {
        cleaned
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Program,
    Copybook,
    Unit,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Program => "program",
            Kind::Copybook => "copybook",
            Kind::Unit => "unit",
        }
    }
}

pub(crate) struct Module {
    pub key: String,
    pub path: String,
    pub program: Program,
    pub called: bool,
    pub entry: bool,
}

pub(crate) struct RecordType {
    pub key: String,
    pub book: String,
    pub owner: usize,
    pub fields: Vec<super::ir::VarId>,
}

pub(crate) struct SourceState {
    pub path: String,
    pub id: String,
    pub kind: Kind,
    pub lines: u64,
    pub tracker: Option<Tracker>,
    pub modules: Vec<usize>,
    pub book: Option<String>,
    pub extra: Vec<Warning>,
    pub failed: bool,
}

pub(crate) struct Built {
    pub modules: Vec<Module>,
    pub record_programs: Vec<Program>,
    pub records: Vec<RecordType>,
    pub sources: Vec<SourceState>,
    pub edges: BTreeSet<GraphEdge>,
    pub book_uses: BTreeMap<String, u64>,
}

pub(crate) struct Clock {
    pub totals: BTreeMap<&'static str, (SystemTime, Duration, u64)>,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            totals: BTreeMap::new(),
        }
    }

    pub fn run<T>(
        &mut self,
        phase: Phase,
        work: impl FnOnce() -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let started = SystemTime::now();
        let instant = Instant::now();
        let value = work();
        let entry = self
            .totals
            .entry(phase.as_str())
            .or_insert((started, Duration::ZERO, 0));
        entry.1 += instant.elapsed();
        entry.2 += 1;
        value
    }

    pub fn add(&mut self, phase: Phase, started: SystemTime, duration: Duration) {
        let entry = self
            .totals
            .entry(phase.as_str())
            .or_insert((started, Duration::ZERO, 0));
        entry.0 = entry.0.min(started);
        entry.1 += duration;
        entry.2 += 1;
    }

    fn records(&self, details: &BTreeMap<&'static str, String>) -> Vec<PhaseRecord> {
        let order = [
            Phase::Lex,
            Phase::Parse,
            Phase::Transform,
            Phase::Generate,
            Phase::Report,
        ];
        order
            .iter()
            .filter_map(|phase| {
                self.totals
                    .get(phase.as_str())
                    .map(|(started, duration, _)| PhaseRecord {
                        phase: *phase,
                        started: *started,
                        duration: *duration,
                        detail: details.get(phase.as_str()).cloned().unwrap_or_default(),
                    })
            })
            .collect()
    }
}

pub(crate) fn failure_warning(source: SourceLanguage, error: &EngineError) -> Warning {
    let (line, code) = match error {
        EngineError::Syntax { line, .. } | EngineError::TooDeep { line, .. } => (*line, ""),
        _ => (1, ""),
    };
    let _ = code;
    Warning {
        line: line as u64,
        code: match source {
            SourceLanguage::Cobol => "COBOL-UNKNOWN".into(),
            SourceLanguage::Delphi => "DELPHI-UNKNOWN".into(),
        },
        severity: crate::model::Severity::Error,
        message: format!("El archivo no se pudo traducir y se omitió: {error}"),
    }
}

pub(crate) fn used_externs(program: &Program) -> BTreeSet<RoutineId> {
    let mut used = BTreeSet::new();
    let mut bodies: Vec<&Vec<Stmt>> = vec![&program.entry];
    for routine in &program.routines {
        bodies.push(&routine.body);
    }
    for body in bodies {
        walk_stmts(body, &mut |stmt| {
            if let Stmt::Call { routine, .. } = stmt
                && program.link.is_extern(*routine)
            {
                used.insert(*routine);
            }
            for expr in stmt.exprs() {
                expr.walk(&mut |inner| {
                    if let Expr::Call(routine, _) = inner
                        && program.link.is_extern(*routine)
                    {
                        used.insert(*routine);
                    }
                });
            }
        });
    }
    used
}

pub(crate) fn prune_imported_consts(program: &mut Program) {
    let mut bodies: Vec<Stmt> = program.entry.clone();
    for routine in &program.routines {
        bodies.extend(routine.body.iter().cloned());
    }
    let unused: Vec<_> = program
        .globals
        .iter()
        .copied()
        .filter(|id| {
            let var = program.var(*id);
            var.kind == VarKind::Const && var.line == 0 && count_var_uses(&bodies, *id) == 0
        })
        .collect();
    let others: Vec<_> = program
        .globals
        .iter()
        .copied()
        .filter(|id| !unused.contains(id))
        .collect();
    let referenced_in_inits = |id: super::ir::VarId| {
        others.iter().any(|other| {
            program
                .var(*other)
                .init
                .as_ref()
                .is_some_and(|init| init.mentions(id))
        })
    };
    let removable: Vec<_> = unused
        .iter()
        .copied()
        .filter(|id| !referenced_in_inits(*id))
        .collect();
    program.globals.retain(|id| !removable.contains(id));
}

pub(crate) fn topo_order(count: usize, deps: &[BTreeSet<usize>]) -> Vec<usize> {
    let mut state = vec![0u8; count];
    let mut order = Vec::with_capacity(count);
    for start in 0..count {
        if state[start] != 0 {
            continue;
        }
        let mut stack: Vec<(usize, Vec<usize>)> =
            vec![(start, deps[start].iter().copied().collect())];
        state[start] = 1;
        while let Some((node, pending)) = stack.last_mut() {
            if let Some(next) = pending.pop() {
                if next < count && state[next] == 0 {
                    state[next] = 1;
                    let children = deps[next].iter().copied().collect();
                    stack.push((next, children));
                }
            } else {
                let node = *node;
                state[node] = 2;
                order.push(node);
                stack.pop();
            }
        }
    }
    order
}

pub(crate) fn sized(code: &str) -> Result<(), EngineError> {
    if code.len() > super::MAX_BYTES {
        return Err(EngineError::TooLarge(code.len()));
    }
    let lines = code.lines().count();
    if lines > super::MAX_LINES {
        return Err(EngineError::TooManyLines(lines));
    }
    Ok(())
}

fn check_limits(request: &ProjectRequest) -> Result<(), EngineError> {
    if request.files.is_empty() {
        return Err(EngineError::Empty);
    }
    if request.files.len() > MAX_FILES {
        return Err(EngineError::syntax(
            1,
            1,
            format!(
                "el proyecto tiene {} archivos; el máximo es {MAX_FILES}",
                request.files.len()
            ),
        ));
    }
    let total: usize = request.files.iter().map(|file| file.content.len()).sum();
    if total > MAX_TOTAL_BYTES {
        return Err(EngineError::TooLarge(total));
    }
    let mut seen = BTreeSet::new();
    for file in &request.files {
        if !valid_path(&file.path) {
            return Err(EngineError::syntax(
                1,
                1,
                format!("ruta de archivo no permitida: {}", file.path),
            ));
        }
        if !seen.insert(file.path.to_ascii_lowercase()) {
            return Err(EngineError::syntax(
                1,
                1,
                format!("ruta de archivo repetida: {}", file.path),
            ));
        }
    }
    Ok(())
}

pub fn translate_project(
    request: &ProjectRequest,
    deadline: Option<Instant>,
) -> Result<ProjectTranslation, EngineError> {
    translate_project_with(request, deadline, file_concurrency())
}

pub fn translate_project_with(
    request: &ProjectRequest,
    deadline: Option<Instant>,
    workers: usize,
) -> Result<ProjectTranslation, EngineError> {
    translate_project_configured(request, deadline, workers, ProjectOptions::default())
}

pub fn translate_project_configured(
    request: &ProjectRequest,
    deadline: Option<Instant>,
    workers: usize,
    options: ProjectOptions,
) -> Result<ProjectTranslation, EngineError> {
    let total = Instant::now();
    check_limits(request)?;
    let budget = Budget::new(deadline);
    let mut clock = Clock::new();
    let mut ignored: Vec<String> = request.ignored.clone();
    let mut files: Vec<&ProjectFile> = Vec::new();
    for file in &request.files {
        if accepts(request.source, &file.path) {
            files.push(file);
        } else {
            ignored.push(file.path.clone());
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    ignored.sort();
    ignored.dedup();
    if files.is_empty() {
        return Err(EngineError::Empty);
    }
    let mut built = match request.source {
        SourceLanguage::Cobol => {
            cobol::build(&files, &budget, &mut clock, workers, options.display)?
        }
        SourceLanguage::Delphi => {
            delphi::build(&files, &budget, &mut clock, workers, options.display)?
        }
    };
    budget.check()?;
    let layout = layout::Layout::new(request.target, &request.name, request.source);
    let generated = clock.run(Phase::Generate, || {
        budget.check()?;
        layout.emit(&mut built, &budget, workers)
    })?;
    budget.check()?;
    let started_report = Instant::now();
    let (report, mut metrics) = build_report(&mut built, &generated, ignored, request.source);
    let report_elapsed = started_report.elapsed();
    clock
        .totals
        .entry(Phase::Report.as_str())
        .or_insert((SystemTime::now(), Duration::ZERO, 0))
        .1 += report_elapsed;
    metrics.total_ms = total.elapsed().as_millis() as u64;
    let mut details = BTreeMap::new();
    details.insert(
        Phase::Lex.as_str(),
        format!("{} archivos {}", metrics.files, request.source.as_str()),
    );
    details.insert(
        Phase::Parse.as_str(),
        format!(
            "{} nodos y {} aristas en el grafo",
            report.graph.nodes.len(),
            report.graph.edges.len()
        ),
    );
    details.insert(
        Phase::Transform.as_str(),
        format!("{} módulos", built.modules.len()),
    );
    details.insert(
        Phase::Generate.as_str(),
        format!(
            "{} archivos de {} ({} líneas)",
            generated.files.len(),
            request.target.as_str(),
            metrics.lines_out
        ),
    );
    details.insert(Phase::Report.as_str(), report.summary.clone());
    let phases = clock.records(&details);
    Ok(ProjectTranslation {
        result: ProjectResult {
            engine_version: ENGINE_VERSION.to_string(),
            files: generated.files,
            entrypoint: generated.entrypoint,
            report,
        },
        metrics,
        phases,
    })
}

pub fn translate_project_isolated(
    request: ProjectRequest,
    deadline: Option<Instant>,
    options: ProjectOptions,
) -> Result<ProjectTranslation, EngineError> {
    let handle = std::thread::Builder::new()
        .name("migrador-project".into())
        .stack_size(STACK_SIZE)
        .spawn(move || {
            translate_project_configured(&request, deadline, file_concurrency(), options)
        });
    match handle {
        Ok(handle) => handle.join().unwrap_or_else(|_| {
            Err(EngineError::syntax(
                1,
                1,
                "el motor no pudo procesar el proyecto",
            ))
        }),
        Err(_) => Err(EngineError::syntax(
            1,
            1,
            "el motor no pudo procesar el proyecto",
        )),
    }
}

pub(crate) struct Generated {
    pub files: Vec<ProjectFile>,
    pub entrypoint: String,
    pub outputs: BTreeMap<String, Vec<String>>,
}

fn merge_rules(into: &mut BTreeMap<String, RuleUsage>, rules: &[RuleUsage]) {
    for rule in rules {
        let entry = into.entry(rule.id.clone()).or_insert_with(|| RuleUsage {
            id: rule.id.clone(),
            title: rule.title.clone(),
            count: 0,
            lines: Vec::new(),
        });
        entry.count += rule.count;
    }
}

fn build_report(
    built: &mut Built,
    generated: &Generated,
    ignored: Vec<String>,
    source: SourceLanguage,
) -> (ProjectReport, ProjectMetrics) {
    let mut per_file = Vec::new();
    let mut warnings = Vec::new();
    let mut rules: BTreeMap<String, RuleUsage> = BTreeMap::new();
    let mut statements = 0;
    let mut translated = 0;
    let mut lines_in = 0;
    for state in &mut built.sources {
        lines_in += state.lines;
        let output = generated
            .outputs
            .get(&state.path)
            .cloned()
            .unwrap_or_default();
        let mut file = FileReport {
            path: state.path.clone(),
            output,
            statements: 0,
            statements_translated: 0,
            coverage: 1.0,
            rules_applied: Vec::new(),
            warnings: Vec::new(),
        };
        if let Some(tracker) = state.tracker.take() {
            let outcome = tracker.finish();
            file.statements = outcome.statements;
            file.statements_translated = outcome.translated;
            file.coverage = report::coverage(outcome.translated, outcome.statements);
            file.rules_applied = outcome.rules;
            file.warnings = outcome.warnings;
        }
        if state.kind == Kind::Copybook {
            let count = built.book_uses.get(&state.id).copied().unwrap_or(0);
            if count > 0 {
                let info = super::rules::Rule::CobolCopybook.info();
                file.rules_applied = vec![RuleUsage {
                    id: info.id.to_string(),
                    title: info.title.to_string(),
                    count,
                    lines: Vec::new(),
                }];
            }
            file.statements = 0;
            file.statements_translated = 0;
            file.coverage = 1.0;
        }
        file.warnings.extend(state.extra.iter().cloned());
        file.warnings
            .sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.code.cmp(&b.code)));
        file.warnings.dedup();
        statements += file.statements;
        translated += file.statements_translated;
        if state.kind != Kind::Copybook {
            merge_rules(&mut rules, &file.rules_applied);
        }
        for warning in &file.warnings {
            warnings.push(ProjectWarning {
                path: file.path.clone(),
                line: warning.line,
                code: warning.code.clone(),
                severity: warning.severity,
                message: warning.message.clone(),
            });
        }
        per_file.push(file);
    }
    let book_total: u64 = built.book_uses.values().sum();
    let _ = book_total;
    let rules: Vec<RuleUsage> = rules.into_values().collect();
    let mut nodes: Vec<GraphNode> = built
        .sources
        .iter()
        .filter(|state| !state.failed || state.kind == Kind::Copybook)
        .map(|state| GraphNode {
            id: state.id.clone(),
            path: state.path.clone(),
            kind: state.kind.as_str().to_string(),
        })
        .collect();
    nodes.sort_by(|a, b| {
        kind_rank(&a.kind)
            .cmp(&kind_rank(&b.kind))
            .then_with(|| a.id.cmp(&b.id))
    });
    let known: BTreeSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
    let edges: Vec<GraphEdge> = built
        .edges
        .iter()
        .filter(|edge| known.contains(edge.from.as_str()) && known.contains(edge.to.as_str()))
        .cloned()
        .collect();
    let lines_out: u64 = generated
        .files
        .iter()
        .map(|file| file.content.lines().count() as u64)
        .sum();
    let noun = if statements == 1 {
        "sentencia traducida"
    } else {
        "sentencias traducidas"
    };
    let files = built.sources.len() as u64;
    let blocking = report::blocking(warnings.iter().map(|warning| &warning.severity));
    let summary = format!(
        "{} {}, {translated} de {statements} {noun}, {} {}, {} {}{}",
        files,
        if files == 1 { "archivo" } else { "archivos" },
        rules.len(),
        if rules.len() == 1 { "regla" } else { "reglas" },
        warnings.len(),
        if warnings.len() == 1 {
            "advertencia"
        } else {
            "advertencias"
        },
        report::blocking_note(blocking)
    );
    let _ = source;
    let metrics = ProjectMetrics {
        total_ms: 0,
        files,
        lines_in,
        lines_out,
        statements,
        statements_translated: translated,
        rules_applied: rules.len() as u64,
        warnings: warnings.len() as u64,
        blocking,
        coverage: report::coverage(translated, statements),
    };
    let report = ProjectReport {
        per_file,
        rules_applied: rules,
        warnings,
        graph: Graph { nodes, edges },
        ignored,
        summary,
    };
    (report, metrics)
}

fn kind_rank(kind: &str) -> u8 {
    match kind {
        "program" => 0,
        "unit" => 1,
        _ => 2,
    }
}
