import { type AppliedRule, type MigrationReport, type ReportWarning, type Severity, statusLabel } from '../core/models';

export type TraceTone = 'rule' | Severity;

export interface LineTrace {
  line: number;
  rules: AppliedRule[];
  warnings: ReportWarning[];
  tone: TraceTone;
}

export type TraceIndex = ReadonlyMap<number, LineTrace>;

const SEVERITY_RANK: Record<Severity, number> = { blocking: 0, error: 1, warning: 2, info: 3 };

const isLine = (line: number) => Number.isInteger(line) && line > 0;

export function traceTone(rules: readonly AppliedRule[], warnings: readonly ReportWarning[]): TraceTone {
  const worst = [...warnings].sort((a, b) => SEVERITY_RANK[a.severity] - SEVERITY_RANK[b.severity])[0]?.severity;
  if (worst === 'blocking' || worst === 'error' || worst === 'warning') return worst;
  return rules.length || !worst ? 'rule' : worst;
}

export function buildTraceIndex(report: Pick<MigrationReport, 'rulesApplied' | 'warnings'> | null | undefined): TraceIndex {
  const rulesByLine = new Map<number, AppliedRule[]>();
  const warningsByLine = new Map<number, ReportWarning[]>();
  for (const rule of report?.rulesApplied ?? []) {
    for (const line of new Set(rule.lines)) {
      if (isLine(line)) rulesByLine.set(line, [...(rulesByLine.get(line) ?? []), rule]);
    }
  }
  for (const warning of report?.warnings ?? []) {
    if (isLine(warning.line)) warningsByLine.set(warning.line, [...(warningsByLine.get(warning.line) ?? []), warning]);
  }
  const lines = [...new Set([...rulesByLine.keys(), ...warningsByLine.keys()])].sort((a, b) => a - b);
  return new Map(
    lines.map((line) => {
      const rules = rulesByLine.get(line) ?? [];
      const warnings = (warningsByLine.get(line) ?? []).sort((a, b) => SEVERITY_RANK[a.severity] - SEVERITY_RANK[b.severity]);
      return [line, { line, rules, warnings, tone: traceTone(rules, warnings) }];
    }),
  );
}

export function describeTrace(trace: LineTrace): string {
  const rules = trace.rules.map((rule) => `${rule.id}, ${rule.title} (${rule.count === 1 ? '1 vez' : `${rule.count} veces`})`);
  const warnings = trace.warnings.map((warning) => `${statusLabel(warning.severity)} ${warning.code}: ${warning.message}`);
  return [`Línea ${trace.line}`, ...rules, ...warnings].join('. ');
}
