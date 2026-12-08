import { ChangeDetectionStrategy, Component, computed, input, linkedSignal, output } from '@angular/core';
import { MatTableModule } from '@angular/material/table';
import { MatTabsModule } from '@angular/material/tabs';
import { blockingCount, blockingSummary, type Job, type ReportWarning, statusLabel } from '../core/models';
import { formatCount, formatMs, formatPercent } from './format';

export interface MetricChip {
  label: string;
  value: string;
}

export function metricChips(job: Job | null): MetricChip[] {
  if (!job) return [];
  const metrics = job.metrics ?? {};
  return [
    { label: 'cobertura', value: formatPercent(metrics.coverage) },
    { label: 'líneas origen', value: formatCount(metrics.linesIn ?? job.request?.lines) },
    { label: 'líneas destino', value: formatCount(metrics.linesOut) },
    { label: 'reglas', value: formatCount(metrics.rulesApplied ?? job.result?.report.rulesApplied.length) },
    { label: 'pendientes', value: formatCount(metrics.warnings ?? job.result?.report.warnings.length) },
    { label: 'tiempo', value: formatMs(metrics.totalMs) },
  ];
}

export const PENDING_TAB = 1;

const SEVERITY_ORDER: Record<ReportWarning['severity'], number> = { blocking: 0, error: 1, warning: 2, info: 3 };

export function sortWarnings<T extends ReportWarning>(warnings: readonly T[]): T[] {
  return [...warnings].sort((a, b) => SEVERITY_ORDER[a.severity] - SEVERITY_ORDER[b.severity] || a.line - b.line);
}

@Component({
  selector: 'mg-report-panel',
  imports: [MatTabsModule, MatTableModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './report-panel.html',
  styleUrl: './report-panel.scss',
})
export class ReportPanel {
  readonly job = input<Job | null>(null);
  readonly lineSelected = output<number>();

  protected readonly chips = computed(() => metricChips(this.job()));
  protected readonly report = computed(() => this.job()?.result?.report ?? null);
  protected readonly warnings = computed(() => sortWarnings(this.report()?.warnings ?? []));
  protected readonly blocking = computed(() => blockingCount(this.report()?.warnings));
  protected readonly blockingSummary = blockingSummary;
  protected readonly tab = linkedSignal({ source: this.report, computation: (report): number => (report?.warnings.length ? PENDING_TAB : 0) });

  protected readonly statusLabel = statusLabel;
  protected readonly warningColumns = ['severity', 'code', 'line', 'message'];

  protected select(line: number): void {
    this.lineSelected.emit(line);
  }
}
