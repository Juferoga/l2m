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
