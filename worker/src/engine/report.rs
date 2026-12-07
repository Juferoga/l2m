use crate::model::{JobMetrics, Report, Severity};

use super::rules::Tracker;

fn plural(count: u64, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {plural}")
    }
}

pub fn coverage(translated: u64, statements: u64) -> f64 {
    if statements == 0 {
        return 1.0;
    }
    let ratio = translated as f64 / statements as f64;
    (ratio * 10_000.0).round() / 10_000.0
}

/// Pendientes que cambian el flujo de control del programa.
pub fn blocking<'a>(severities: impl IntoIterator<Item = &'a Severity>) -> u64 {
    severities
        .into_iter()
        .filter(|severity| severity.is_blocking())
        .count() as u64
}

/// Cola del resumen cuando hay pendientes bloqueantes; vacía si no hay.
pub fn blocking_note(count: u64) -> String {
    if count == 0 {
        return String::new();
    }
    format!(" ({})", plural(count, "bloqueante", "bloqueantes"))
}

pub fn build(tracker: Tracker, source: &str, code: &str) -> (Report, JobMetrics) {
    let outcome = tracker.finish();
    let rules = outcome.rules.len() as u64;
    let warnings = outcome.warnings.len() as u64;
    let blocking = blocking(outcome.warnings.iter().map(|warning| &warning.severity));
    let noun = if outcome.statements == 1 {
        "sentencia traducida"
    } else {
        "sentencias traducidas"
    };
    let summary = format!(
        "{} de {} {noun}, {}, {}{}",
        outcome.translated,
        outcome.statements,
        plural(rules, "regla", "reglas"),
        plural(warnings, "advertencia", "advertencias"),
        blocking_note(blocking)
    );
    let metrics = JobMetrics {
        lines_in: source.lines().count() as u64,
        lines_out: code.lines().count() as u64,
        statements: outcome.statements,
        statements_translated: outcome.translated,
        rules_applied: rules,
        warnings,
        blocking,
        coverage: coverage(outcome.translated, outcome.statements),
        ..JobMetrics::default()
    };
    let report = Report {
        rules_applied: outcome.rules,
        warnings: outcome.warnings,
        summary,
    };
    (report, metrics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::rules::{Code, Rule};

    #[test]
    fn summarizes_like_the_contract() {
        let mut tracker = Tracker::default();
        tracker.translated(Rule::CobolIf, 1);
        tracker.translated(Rule::CobolDisplay, 2);
        tracker.translated(Rule::CobolDisplay, 4);
        let (report, metrics) = build(tracker, "a\nb\nc", "x\ny");
        assert_eq!(
            report.summary,
            "3 de 3 sentencias traducidas, 2 reglas, 0 advertencias"
        );
        assert_eq!(metrics.coverage, 1.0);
        assert_eq!(metrics.lines_in, 3);
        assert_eq!(report.rules_applied[1].lines, vec![2, 4]);
    }

    #[test]
    fn counts_untranslated_statements_against_coverage() {
        let mut tracker = Tracker::default();
        tracker.translated(Rule::CobolMove, 1);
        tracker.untranslated(Code::CobolGoto, 2, "GO TO".into(), 1);
        tracker.untranslated(Code::CobolGoto, 3, "GO TO".into(), 1);
        let (report, metrics) = build(tracker, "", "");
        assert_eq!(metrics.coverage, 0.3333);
        assert_eq!(report.warnings.len(), 2);
        assert_eq!(metrics.blocking, 2);
        assert_eq!(
            report.summary,
            "1 de 3 sentencias traducidas, 1 regla, 2 advertencias (2 bloqueantes)"
        );
    }
}
