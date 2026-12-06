import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import { makeJob } from '../core/testing';
import { ReportPanel } from './report-panel';

const done = makeJob();

const meta = preview.meta({
  title: 'Componentes/Reporte',
  component: ReportPanel,
  args: { lineSelected: fn() },
  render: (args) => ({
    props: args,
    template: '<mg-report-panel style="display: block; max-width: 760px" [job]="job" (lineSelected)="lineSelected($event)" />',
  }),
});

export const Completada = meta.story({ args: { job: done } });

export const SinAdvertencias = meta.story({
  args: {
    job: makeJob({
      metrics: { ...done.metrics, warnings: 0, coverage: 1 },
      result: done.result && {
        ...done.result,
        report: { ...done.result.report, warnings: [], summary: '4 de 4 sentencias traducidas, 2 reglas, 0 warnings' },
      },
    }),
  },
});

export const EnCurso = meta.story({ args: { job: makeJob({}, 'running') } });

export const Vacio = meta.story({ name: 'Vacío', args: { job: null } });
