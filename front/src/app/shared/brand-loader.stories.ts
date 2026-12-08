import { signal } from '@angular/core';
import { applicationConfig } from '@storybook/angular-vite';
import preview from '../../../.storybook/preview';
import { Loading } from '../core/loading';
import { BrandLoader } from './brand-loader';

const meta = preview.meta({
  title: 'Componentes/Cargador',
  component: BrandLoader,
  parameters: { layout: 'fullscreen' },
  decorators: [applicationConfig({ providers: [{ provide: Loading, useValue: { visible: signal(true) } }] })],
  render: () => ({
    template: `
      <div style="min-height: 320px; padding: 96px 56px; background: var(--mg-paper); color: var(--mg-ink)">
        <p style="max-width: 56ch">La página sigue a la vista mientras el cargador avisa que hay una carga en curso.</p>
        <mg-brand-loader />
      </div>
    `,
  }),
});

export const EnCurso = meta.story({ name: 'En curso' });
