import { type Job, blockingCount, blockingSummary, languageLabel, statusLabel } from '../core/models';
import { formatMs, formatPercent } from './format';
import { sortWarnings } from './report-panel';

function cell(value: string | number): string {
  return String(value).replace(/\|/g, '\\|').replace(/\r?\n/g, ' ');
}

function table(head: string[], rows: (string | number)[][]): string[] {
  return [`| ${head.join(' | ')} |`, `|${head.map(() => '---').join('|')}|`, ...rows.map((row) => `| ${row.map(cell).join(' | ')} |`)];
}

export function reportFileName(job: Job): string {
  const base = (job.result?.fileName ?? job.request?.fileName ?? job.id).replace(/\.[^.]+$/, '');
  return `${base}-reporte.md`;
}

export function reportMarkdown(job: Job): string {
  const report = job.result?.report;
  const request = job.request;
  const metrics = job.metrics ?? {};
  const warnings = sortWarnings(report?.warnings ?? []);
  const lines = [
    `# Reporte de migración ${job.id}`,
    '',
    `- Origen → destino: ${languageLabel(request.sourceLanguage)} → ${languageLabel(request.targetLanguage)}`,
    `- Archivo: ${request.fileName ?? 'sin nombre'}${job.result?.fileName ? ` → ${job.result.fileName}` : ''}`,
    `- Estado: ${statusLabel(job.status)}`,
    `- Cobertura: ${formatPercent(metrics.coverage)}`,
    `- Tiempo: ${formatMs(metrics.totalMs)}`,
  ];
  if (job.result?.engineVersion) lines.push(`- Motor: ${job.result.engineVersion}`);
  const blocking = blockingCount(warnings);
  if (blocking) lines.push('', `> **${blockingSummary(blocking)}**`);
  if (report?.summary) lines.push('', report.summary);

  lines.push('', `## Pendientes por revisar (${warnings.length})`, '');
  if (warnings.length) {
    lines.push(...table(['Línea', 'Código', 'Severidad', 'Mensaje'], warnings.map((warning) => [warning.line, warning.code, statusLabel(warning.severity), warning.message])));
  } else {
    lines.push('Sin pendientes: todo se tradujo.');
  }

  const rules = report?.rulesApplied ?? [];
  lines.push('', `## Reglas aplicadas (${rules.length})`, '');
  if (rules.length) {
    lines.push(...table(['Regla', 'Título', 'Veces', 'Líneas'], rules.map((rule) => [rule.id, rule.title, rule.count, rule.lines.join(', ')])));
  } else {
    lines.push('Ninguna regla aplicada.');
  }
  return `${lines.join('\n')}\n`;
}
