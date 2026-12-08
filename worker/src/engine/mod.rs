pub mod cobol;
pub mod colecciones;
pub mod delphi;
pub mod emit;
pub mod error;
pub mod ir;
pub mod names;
pub mod project;
pub mod report;
pub mod rtl;
pub mod rules;
pub mod transform;

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

pub use error::EngineError;

use crate::model::{
    DisplayMode, ENGINE_VERSION, JobMetrics, JobResult, PhasesMs, SourceLanguage, TargetLanguage,
};

pub const MAX_BYTES: usize = 64 * 1024;
pub const MAX_LINES: usize = 5000;
pub const MAX_DEPTH: usize = 64;
pub const MAX_TERMS: usize = 256;
pub const TIMEOUT: Duration = Duration::from_secs(5);
pub const STACK_SIZE: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Lex,
    Parse,
    Transform,
    Generate,
    Report,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lex => "lex",
            Self::Parse => "parse",
            Self::Transform => "transform",
            Self::Generate => "generate",
            Self::Report => "report",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PhaseRecord {
    pub phase: Phase,
    pub started: SystemTime,
    pub duration: Duration,
    pub detail: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    pub source: SourceLanguage,
    pub target: TargetLanguage,
    pub code: &'a str,
    pub file_name: Option<&'a str>,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub fragment: bool,
    pub deadline: Option<Instant>,
    pub display: DisplayMode,
}

#[derive(Debug, Clone)]
pub struct Translation {
    pub result: JobResult,
    pub metrics: JobMetrics,
    pub phases: Vec<PhaseRecord>,
}

pub const MAX_PROJECT_TOKENS: usize = 600_000;
pub const MAX_PROJECT_OUTPUT: usize = 20 * 1024 * 1024;

pub struct Budget {
    deadline: Option<Instant>,
    ticks: AtomicU32,
    tokens: AtomicUsize,
    output: AtomicUsize,
}

impl Budget {
    pub fn new(deadline: Option<Instant>) -> Self {
        Self {
            deadline,
            ticks: AtomicU32::new(0),
            tokens: AtomicUsize::new(0),
            output: AtomicUsize::new(0),
        }
    }

    pub fn unlimited() -> Self {
        Self::new(None)
    }

    pub fn tick(&self) -> Result<(), EngineError> {
        let ticks = self.ticks.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        if ticks.is_multiple_of(256) {
            self.check()?;
        }
        Ok(())
    }

    pub fn spend_tokens(&self, count: usize) -> Result<(), EngineError> {
        let total = self
            .tokens
            .fetch_add(count, Ordering::Relaxed)
            .saturating_add(count);
        if total > MAX_PROJECT_TOKENS {
            return Err(EngineError::Limit(format!(
                "El proyecto expande más de {MAX_PROJECT_TOKENS} tokens de COBOL (contando cada COPY)"
            )));
        }
        Ok(())
    }

    pub fn spend_output(&self, bytes: usize) -> Result<(), EngineError> {
        let total = self
            .output
            .fetch_add(bytes, Ordering::Relaxed)
            .saturating_add(bytes);
        if total > MAX_PROJECT_OUTPUT {
            return Err(EngineError::Limit(format!(
                "El código generado supera {MAX_PROJECT_OUTPUT} bytes"
            )));
        }
        self.check()
    }

    pub fn check(&self) -> Result<(), EngineError> {
        match self.deadline {
            Some(deadline) if Instant::now() > deadline => Err(EngineError::Timeout),
            _ => Ok(()),
        }
    }
}

pub fn validate(code: &str) -> Result<(), EngineError> {
    if code.trim().is_empty() {
        return Err(EngineError::Empty);
    }
    if code.len() > MAX_BYTES {
        return Err(EngineError::TooLarge(code.len()));
    }
    let lines = code.lines().count();
    if lines > MAX_LINES {
        return Err(EngineError::TooManyLines(lines));
    }
    Ok(())
}

fn stem(file_name: &str) -> Option<String> {
    let base = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
    let stem = base.split('.').next().unwrap_or(base).trim();
    (!stem.is_empty() && stem.chars().any(|ch| ch.is_ascii_alphanumeric()))
        .then(|| stem.to_string())
}

struct Clock {
    phases: Vec<PhaseRecord>,
}

impl Clock {
    fn run<T>(
        &mut self,
        phase: Phase,
        work: impl FnOnce() -> Result<(T, String), EngineError>,
    ) -> Result<T, EngineError> {
        let started = SystemTime::now();
        let instant = Instant::now();
        let (value, detail) = work()?;
        self.phases.push(PhaseRecord {
            phase,
            started,
            duration: instant.elapsed(),
            detail,
        });
        Ok(value)
    }

    fn ms(&self, phase: Phase) -> u64 {
        self.phases
            .iter()
            .filter(|record| record.phase == phase)
            .map(|record| record.duration.as_millis() as u64)
            .sum()
    }
}

pub fn translate(request: &Request<'_>, options: &Options) -> Result<Translation, EngineError> {
    let total = Instant::now();
    validate(request.code)?;
    let budget = Budget::new(options.deadline);
    let mut clock = Clock { phases: Vec::new() };
    let name = request.file_name.and_then(stem);
    let mut notes: Vec<(rules::Code, usize, String)> = Vec::new();
    let (mut program, mut tracker) = match request.source {
        SourceLanguage::Cobol => {
            let (tokens, lexed) = clock.run(Phase::Lex, || {
                let lexed = cobol::lexer::lex_notes(request.code, &budget)?;
                let detail = format!("{} tokens COBOL", lexed.0.len());
                Ok((lexed, detail))
            })?;
            notes.extend(
                lexed
                    .into_iter()
                    .map(|(line, message)| (rules::Code::CobolUnknown, line, message)),
            );
            let ast = clock.run(Phase::Parse, || {
                let ast = cobol::parser::parse(&tokens, &budget)?;
                let detail = format!(
                    "{} campos de datos, {} párrafos o secciones",
                    ast.items.len(),
                    ast.units.len()
                );
                Ok((ast, detail))
            })?;
            clock.run(Phase::Transform, || {
                let env = cobol::lower::Env {
                    display: options.display,
                    ..Default::default()
                };
                let lowered = cobol::lower::lower_with(&ast, name.as_deref(), &budget, &env)?;
                Ok((lowered, String::new()))
            })?
        }
        SourceLanguage::Delphi => {
            let lexed = clock.run(Phase::Lex, || {
                let lexed = delphi::lexer::lex_full(request.code, &budget)?;
                let detail = format!("{} tokens Delphi", lexed.tokens.len());
                Ok((lexed, detail))
            })?;
            notes.extend(
                lexed
                    .notes
                    .into_iter()
                    .map(|(line, message)| (rules::Code::DelphiUnknown, line, message)),
            );
            let ast = clock.run(Phase::Parse, || {
                let ast = delphi::parser::parse_mode(&lexed.tokens, lexed.mode, &budget)?;
                let detail = format!(
                    "{} declaraciones, {} rutinas",
                    ast.decls.len(),
                    ast.routines.len()
                );
                Ok((ast, detail))
            })?;
            notes.extend(
                ast.notes
                    .iter()
                    .map(|(line, message)| (rules::Code::DelphiUnknown, *line, message.clone())),
            );
            clock.run(Phase::Transform, || {
                let env = delphi::lower::Env {
                    display: options.display,
                    ..Default::default()
                };
                let lowered = delphi::lower::lower_with(&ast, name.as_deref(), &budget, &env)?;
                Ok((lowered, String::new()))
            })?
        }
    };
    for (code, line, message) in notes {
        tracker.warn(code, line, message);
    }
    if request.target == TargetLanguage::Rust {
        tracker.forgive(rules::Code::DelphiVarParam);
    }
    budget.check()?;
    let transform_started = Instant::now();
    transform::run(&mut program);
    if let Some(record) = clock
        .phases
        .iter_mut()
        .find(|record| record.phase == Phase::Transform)
    {
        record.duration += transform_started.elapsed();
        record.detail = format!(
            "{} variables, {} rutinas, {} sentencias",
            program.globals.len(),
            program.routines.len(),
            tracker.statements
        );
    }
    let code = clock.run(Phase::Generate, || {
        budget.check()?;
        let code = emit::generate(&program, request.target, options.fragment);
        let detail = format!(
            "{} líneas de {}",
            code.lines().count(),
            request.target.as_str()
        );
        Ok((code, detail))
    })?;
    let file_name = emit::file_name(&program, request.target);
    let (report, mut metrics) = clock.run(Phase::Report, || {
        let (report, metrics) = report::build(tracker, request.code, &code);
        let detail = report.summary.clone();
        Ok(((report, metrics), detail))
    })?;
    metrics.phases_ms = PhasesMs {
        lex: clock.ms(Phase::Lex),
        parse: clock.ms(Phase::Parse),
        transform: clock.ms(Phase::Transform),
        generate: clock.ms(Phase::Generate),
        report: clock.ms(Phase::Report),
    };
    metrics.total_ms = total.elapsed().as_millis() as u64;
    Ok(Translation {
        result: JobResult {
            engine_version: ENGINE_VERSION.to_string(),
            file_name,
            code,
            report,
        },
        metrics,
        phases: clock.phases,
    })
}

pub fn translate_isolated(
    request: Request<'_>,
    options: Options,
) -> Result<Translation, EngineError> {
    let fallback = options.clone();
    let code = request.code.to_string();
    let file_name = request.file_name.map(str::to_string);
    let source = request.source;
    let target = request.target;
    let handle = std::thread::Builder::new()
        .name("migrador-engine".into())
        .stack_size(STACK_SIZE)
        .spawn(move || {
            translate(
                &Request {
                    source,
                    target,
                    code: &code,
                    file_name: file_name.as_deref(),
                },
                &options,
            )
        });
    match handle {
        Ok(handle) => handle.join().unwrap_or_else(|_| {
            Err(EngineError::syntax(
                1,
                1,
                "el motor no pudo procesar la entrada",
            ))
        }),
        Err(_) => translate(&request, &fallback),
    }
}
