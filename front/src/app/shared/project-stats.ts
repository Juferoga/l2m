import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import type { ProjectJob } from '../core/models';
import { formatCount, formatMs, formatPercent } from './format';
import type { MetricChip } from './report-panel';

export function projectChips(project: ProjectJob | null): MetricChip[] {
  if (!project) return [];
  const metrics = project.metrics ?? {};
  const report = project.result?.report;
  return [
    { label: 'archivos', value: formatCount(metrics.files ?? project.request.files) },
    { label: 'líneas', value: `${formatCount(metrics.linesIn ?? project.request.lines)} → ${formatCount(metrics.linesOut)}` },
    { label: 'cobertura', value: formatPercent(metrics.coverage) },
    { label: 'reglas', value: formatCount(metrics.rulesApplied ?? report?.rulesApplied.length) },
    { label: 'pendientes', value: formatCount(metrics.warnings ?? report?.warnings.length) },
    { label: 'tiempo', value: formatMs(metrics.totalMs) },
  ];
}

@Component({
  selector: 'mg-project-stats',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <dl aria-label="Métricas del proyecto">
      @for (chip of chips(); track chip.label) {
        <div>
          <dt>{{ chip.label }}</dt>
          <dd>{{ chip.value }}</dd>
        </div>
      }
    </dl>
  `,
  styles: `
    :host {
      display: block;
    }

    dl {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
      margin: 0;
      border-top: 1px solid var(--mg-ink);
      border-left: 1px solid var(--mg-ink);
      background: var(--mat-sys-surface);
    }

    div {
      padding: 14px 16px;
      border-right: 1px solid var(--mg-ink);
      border-bottom: 1px solid var(--mg-ink);
    }

    dt {
      color: var(--mat-sys-on-surface-variant);
      font: 500 11px/1.4 var(--mg-mono);
      letter-spacing: 0.04em;
      text-transform: uppercase;
    }

    dd {
      margin: 6px 0 0;
      font: 600 26px/1 var(--mat-sys-body-medium-font);
      letter-spacing: -0.03em;
      white-space: nowrap;
    }
  `,
})
export class ProjectStats {
  readonly project = input<ProjectJob | null>(null);
  protected readonly chips = computed(() => projectChips(this.project()));
}
