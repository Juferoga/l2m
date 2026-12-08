import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { RouterLink } from '@angular/router';
import { Analytics } from '../../core/analytics';
import { Api } from '../../core/api';
import { Auth } from '../../core/auth';
import { describeError } from '../../core/errors';
import { languageLabel } from '../../core/models';
import { GRAFANA_URL } from '../../core/observability';
import { formatCount, formatPercent } from '../../shared/format';
import { Plot } from '../../shared/plot';
import { categoryChart, durationChart, perDayChart, rankingChart, readPalette } from './metrics-charts';

@Component({
  selector: 'mg-metrics',
  imports: [RouterLink, MatButtonModule, MatIconModule, MatProgressBarModule, Plot],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './metrics.html',
  styleUrl: './metrics.scss',
})
export class Metrics {
  protected readonly summary = inject(Api).summary();
  private readonly palette = readPalette();
  private readonly auth = inject(Auth);
  private readonly analytics = inject(Analytics);

  protected readonly canMigrate = this.auth.canMigrate;
  protected readonly grafana = computed(() => (GRAFANA_URL && this.auth.canMigrate() ? GRAFANA_URL : null));

  protected readonly data = computed(() => (this.summary.hasValue() ? this.summary.value() : null));
  protected readonly error = computed(() => {
    const error = this.summary.error();
    return error ? describeError(error) : null;
  });

  readonly empty = computed(() => {
    const totals = this.data()?.totals;
    return !!totals && totals.jobs === 0 && !totals.projects;
  });

  readonly tiles = computed(() => {
    const totals = this.data()?.totals;
    if (!totals) return [];
    return [
      { label: 'Migraciones', value: formatCount(totals.jobs) },
      { label: 'Completadas', value: formatCount(totals.done) },
      { label: 'Fallidas', value: formatCount(totals.failed) },
      { label: 'Desde caché', value: `${formatCount(totals.cacheHits)} (${formatPercent(totals.jobs ? totals.cacheHits / totals.jobs : 0)})` },
      { label: 'Líneas origen → destino', value: `${formatCount(totals.linesIn)} → ${formatCount(totals.linesOut)}` },
      { label: 'Pendientes', value: formatCount(totals.warnings) },
    ];
  });

  readonly projectTiles = computed(() => {
    const data = this.data();
    const totals = data?.totals;
    if (totals?.projects === undefined) return [];
    const targets = Object.entries(data?.byTargetProjects ?? {})
      .filter(([, count]) => count > 0)
      .sort((a, b) => b[1] - a[1])
      .map(([target, count]) => `${languageLabel(target)} ${formatCount(count)}`)
      .join(' · ');
    return [
      { label: 'Proyectos', value: formatCount(totals.projects) },
      { label: 'Completados', value: formatCount(totals.projectsDone) },
      { label: 'Fallidos', value: formatCount(totals.projectsFailed) },
      { label: 'Por destino', value: targets || '—', small: true },
    ];
  });

  readonly charts = computed(() => {
    const data = this.data();
    if (!data || this.empty()) return null;
    const palette = this.palette;
    return {
      perDay: perDayChart(data.perDay ?? [], palette),
      bySource: categoryChart(data.bySource, palette.primary, palette, languageLabel),
      byTarget: categoryChart(data.byTarget, palette.tertiary, palette, languageLabel),
      byRule: rankingChart(data.byRule, palette.primary, palette),
      byWarning: rankingChart(data.byWarning, palette.error, palette),
      duration: durationChart(data.durationMs, palette),
    };
  });

  protected openGrafana(): void {
    this.analytics.event('grafana/abrir');
  }
}
