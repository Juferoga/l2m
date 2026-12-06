import preview from '../../../.storybook/preview';
import { ShaderBackdrop } from './shader-backdrop';

const meta = preview.meta({
  title: 'Componentes/Fondo animado',
  component: ShaderBackdrop,
  parameters: { layout: 'fullscreen' },
  args: { frameMs: 33 },
  render: (args) => ({
    props: args,
    template: `
      <div style="position: relative; height: 420px; background: #0e0e0e; overflow: hidden">
        <mg-shader-backdrop [frameMs]="frameMs" />
      </div>
    `,
  }),
});

export const Predeterminado = meta.story();

export const Lento = meta.story({ args: { frameMs: 120 } });
