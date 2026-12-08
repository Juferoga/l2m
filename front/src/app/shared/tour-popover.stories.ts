import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import { TOUR_SAMPLE_LABEL, TOUR_STEPS } from '../core/tour';
import { TourPopover } from './tour-popover';

const [welcome, mode, samples, , , , help] = TOUR_STEPS.migrador;

const meta = preview.meta({
  title: 'Componentes/Recorrido guiado',
  component: TourPopover,
  args: { heading: welcome.title, text: welcome.text, position: 0, total: 7, centered: true, action: null, next: fn(), back: fn(), skip: fn(), act: fn() },
  render: (args) => ({
    props: args,
    template: `
      <mg-tour-popover
        [heading]="heading"
        [text]="text"
        [position]="position"
        [total]="total"
        [centered]="centered"
        [action]="action"
        (next)="next()"
        (back)="back()"
        (skip)="skip()"
        (act)="act()"
      />
    `,
  }),
});

export const Bienvenida = meta.story();

export const PasoIntermedio = meta.story({
  name: 'Paso intermedio',
  args: { heading: mode.title, text: mode.text, position: 1, centered: false },
});

export const ConAccion = meta.story({
  name: 'Con acción',
  args: { heading: samples.title, text: samples.text, position: 2, centered: false, action: TOUR_SAMPLE_LABEL },
});

export const UltimoPaso = meta.story({
  name: 'Último paso',
  args: { heading: help.title, text: help.text, position: 6, centered: false },
});

export const SobreElVelo = meta.story({
  name: 'Sobre el velo',
  args: { heading: mode.title, text: mode.text, position: 1, centered: false },
  render: (args) => ({
    props: args,
    template: `
      <div style="position: relative; min-height: 380px; padding: 24px; overflow: hidden">
        <p class="eyebrow">Migrar</p>
        <h1>Del código heredado al moderno</h1>
        <p class="muted" style="max-width: 480px">Pega un archivo o sube un proyecto; el motor lo traduce y deja un reporte con cada advertencia.</p>
        <div class="cdk-overlay-backdrop mg-tour-veil" style="position: absolute; inset: 0; opacity: 1; --mg-tour-top: 12px; --mg-tour-right: 130px; --mg-tour-bottom: 50px; --mg-tour-left: 12px"></div>
        <mg-tour-popover
          style="position: absolute; top: 64px; left: 24px"
          [heading]="heading"
          [text]="text"
          [position]="position"
          [total]="total"
          [centered]="centered"
          [action]="action"
          (next)="next()"
          (back)="back()"
          (skip)="skip()"
          (act)="act()"
        />
      </div>
    `,
  }),
});
