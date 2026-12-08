import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import { SurveyCard } from './survey-card';

const meta = preview.meta({
  title: 'Componentes/Encuesta CES',
  component: SurveyCard,
  args: { stage: 'asking', error: null, send: fn(), later: fn() },
  render: (args) => ({
    props: args,
    template: `<mg-survey-card [stage]="stage" [error]="error" (send)="send($event)" (later)="later()" />`,
  }),
});

export const Pregunta = meta.story();

export const Enviando = meta.story({
  args: { stage: 'sending' },
});

export const ConError = meta.story({
  name: 'Con error',
  args: { error: 'Demasiadas solicitudes seguidas. Espera unos segundos y vuelve a intentar.' },
});

export const Gracias = meta.story({
  args: { stage: 'thanks' },
});

export const SobreElContenido = meta.story({
  name: 'Sobre el contenido',
  render: (args) => ({
    props: args,
    template: `
      <div style="position: relative; min-height: 420px; padding: 24px; overflow: hidden">
        <p class="eyebrow">Migración</p>
        <h1>Nueva migración</h1>
        <p class="muted" style="max-width: 480px">Trabajo 20261208-1a2b3c4d · 3 ms · procesada. El reporte queda a la derecha con cada advertencia.</p>
        <mg-survey-card style="position: absolute; right: 24px; bottom: 24px" [stage]="stage" [error]="error" (send)="send($event)" (later)="later()" />
      </div>
    `,
  }),
});
