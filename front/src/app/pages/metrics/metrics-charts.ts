import type { Data, Layout } from 'plotly.js-basic-dist-min';
import type { DayCount, MetricsSummary } from '../../core/models';
import { resolveColor, resolveSysColor } from '../../shared/plot';

export interface ChartPalette {
  primary: string;
  secondary: string;
  tertiary: string;
  success: string;
  error: string;
  onSurface: string;
  onSurfaceVariant: string;
  outlineVariant: string;
}

export interface Chart {
  data: Data[];
  layout: Partial<Layout>;
}

export function readPalette(): ChartPalette {
  return {
    primary: resolveSysColor('primary'),
    secondary: resolveSysColor('secondary'),
    tertiary: resolveSysColor('tertiary'),
    success: resolveColor('--mg-success'),
    error: resolveSysColor('error'),
    onSurface: resolveSysColor('on-surface'),
    onSurfaceVariant: resolveSysColor('on-surface-variant'),
    outlineVariant: resolveSysColor('outline-variant'),
  };
}

export function baseLayout(palette: ChartPalette, extra: Partial<Layout> = {}): Partial<Layout> {
  const axis = { gridcolor: palette.outlineVariant, linecolor: palette.outlineVariant, zerolinecolor: palette.outlineVariant, automargin: true };
  return {
    height: 260,
    margin: { l: 48, r: 16, t: 8, b: 40 },
    paper_bgcolor: 'rgba(0,0,0,0)',
    plot_bgcolor: 'rgba(0,0,0,0)',
    font: { family: '"IBM Plex Sans", sans-serif', size: 12, color: palette.onSurface },
    showlegend: false,
    xaxis: { ...axis },
    yaxis: { ...axis },
    ...extra,
  };
}

export function topEntries(counts: Record<string, number> | undefined, limit = 10): [string, number][] {
  return Object.entries(counts ?? {})
    .filter(([, value]) => value > 0)
    .sort((a, b) => b[1] - a[1])
    .slice(0, limit);
}

export function perDayChart(perDay: readonly DayCount[], palette: ChartPalette): Chart {
  const days = perDay.map((day) => new Date(`${day.day}T00:00:00`).toLocaleDateString('es-CO', { day: 'numeric', month: 'short' }));
  const line = (name: string, values: number[], color: string): Data => ({
    type: 'scatter',
    mode: 'lines+markers',
    name,
    x: days,
    y: values,
    line: { color, width: 2 },
    marker: { color, size: 6 },
  });
  return {
    data: [
      line('Total', perDay.map((day) => day.total), palette.primary),
      line('Completadas', perDay.map((day) => day.done), palette.success),
      line('Fallidas', perDay.map((day) => day.failed), palette.error),
    ],
    layout: baseLayout(palette, { xaxis: { type: 'category', gridcolor: palette.outlineVariant, linecolor: palette.outlineVariant, automargin: true }, showlegend: true, legend: { orientation: 'h', y: -0.2 } }),
  };
}

export function categoryChart(counts: Record<string, number> | undefined, color: string, palette: ChartPalette, labeler: (key: string) => string = (key) => key): Chart {
  const entries = topEntries(counts);
  return {
    data: [{ type: 'bar', x: entries.map(([key]) => labeler(key)), y: entries.map(([, value]) => value), marker: { color } }],
    layout: baseLayout(palette),
  };
}

export function rankingChart(counts: Record<string, number> | undefined, color: string, palette: ChartPalette, limit = 10): Chart {
  const entries = topEntries(counts, limit).reverse();
  return {
    data: [{ type: 'bar', orientation: 'h', y: entries.map(([key]) => key), x: entries.map(([, value]) => value), marker: { color } }],
    layout: baseLayout(palette, { height: Math.max(160, 40 + entries.length * 26), margin: { l: 16, r: 16, t: 8, b: 32 } }),
  };
}

export function durationChart(duration: MetricsSummary['durationMs'], palette: ChartPalette): Chart {
  const labels = ['p50', 'p95', 'máx.'];
  const values = [duration.p50, duration.p95, duration.max];
  return {
    data: [
      {
        type: 'bar',
        orientation: 'h',
        y: labels,
        x: values,
        text: values.map((value) => `${value} ms`),
        textposition: 'auto',
        marker: { color: [palette.primary, palette.tertiary, palette.secondary] },
      },
    ],
    layout: baseLayout(palette, { height: 160, margin: { l: 16, r: 16, t: 8, b: 32 }, xaxis: { title: { text: 'ms' }, gridcolor: palette.outlineVariant, automargin: true } }),
  };
}
