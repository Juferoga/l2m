import preview from '../../../.storybook/preview';
import type { DayCount } from '../core/models';
import { type Chart, categoryChart, durationChart, perDayChart, rankingChart, readPalette } from '../pages/metrics/metrics-charts';
import { Plot } from './plot';

const perDay: DayCount[] = [
  { day: '2026-11-28', total: 12, done: 10, failed: 2 },
  { day: '2026-11-29', total: 7, done: 7, failed: 0 },
  { day: '2026-11-30', total: 18, done: 15, failed: 3 },
  { day: '2026-12-01', total: 24, done: 22, failed: 2 },
  { day: '2026-12-02', total: 16, done: 13, failed: 3 },
  { day: '2026-12-03', total: 21, done: 20, failed: 1 },
  { day: '2026-12-04', total: 29, done: 27, failed: 2 },
];

const chart = (label: string, build: () => Chart) => ({
  render: () => {
    const { data, layout } = build();
    return {
      props: { data, layout, label },
      template: '<app-plot style="max-width: 760px" [data]="data" [layout]="layout" [label]="label" />',
    };
  },
});

const meta = preview.meta({
  title: 'Componentes/Gráfica',
  component: Plot,
});

export const PorDia = meta.story({ name: 'Por día', ...chart('Migraciones por día', () => perDayChart(perDay, readPalette())) });

export const PorCategoria = meta.story(
  chart('Migraciones por destino', () => {
    const palette = readPalette();
    return categoryChart({ java: 48, node: 31, python: 22, go: 9 }, palette.primary, palette);
  }),
);

export const Ranking = meta.story(
  chart('Reglas más aplicadas', () => {
    const palette = readPalette();
    return rankingChart({ 'COBOL-MOVE': 412, 'COBOL-IF': 288, 'COBOL-PERFORM': 151, 'DELPHI-FUNC': 96, 'COBOL-COMPUTE': 74 }, palette.tertiary, palette);
  }),
);

export const Duracion = meta.story({ name: 'Duración', ...chart('Duración de las migraciones', () => durationChart({ p50: 42, p95: 180, max: 640 }, readPalette())) });
